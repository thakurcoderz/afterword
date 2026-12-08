use sqlx::PgPool;
use sqlx::migrate::Migrator;

use crate::config::Config;
use crate::generators::{ActionItems, FollowUpEmail, Generator, Summary, Worklog};
use crate::models::{PromptSetting, Setting};
use crate::services::{ClaudeCode, ModelClient};
use crate::support::{Error, Result};

pub static MIGRATOR: Migrator = sqlx::migrate!("database/migrations");

pub struct App<M> {
    pub config: Config,
    pub db: PgPool,
    pub model: M,
    pub generators: Vec<Box<dyn Generator>>,
}

/// The one place generators are registered; tests build the same app with a fake model.
pub fn configure<M: ModelClient>(config: Config, db: PgPool, model: M) -> App<M> {
    App {
        config,
        db,
        model,
        // Order is run order: the email and worklog build on the summary and action items.
        generators: vec![
            Box::new(Summary),
            Box::new(ActionItems),
            Box::new(FollowUpEmail),
            Box::new(Worklog),
        ],
    }
}

pub async fn connect(config: Config) -> Result<App<ClaudeCode>> {
    let db = PgPool::connect(&config.database_url).await?;
    MIGRATOR.run(&db).await?;

    let model = ClaudeCode::new(&config);
    Ok(configure(config, db, model))
}

impl<M> App<M> {
    /// `--model` beats the saved setting, which beats the configured default.
    pub async fn model(&self, requested: Option<&str>) -> Result<String> {
        let model = match requested {
            Some(model) => model.to_owned(),
            None => Setting::get(&self.db, Setting::MODEL)
                .await?
                .unwrap_or_else(|| self.config.default_model.clone()),
        };
        Setting::validate_model(&model)?;
        Ok(model)
    }

    pub async fn save_model(&self, id: &str) -> Result<()> {
        Setting::validate_model(id)?;
        Setting::put(&self.db, Setting::MODEL, id).await
    }

    /// Saves a custom system prompt for a generator; `None` goes back to the built-in one.
    pub async fn save_prompt(&self, generator_id: &str, prompt: Option<&str>) -> Result<PromptSetting> {
        let generator = self.generators(&[generator_id.to_owned()])?[0];
        let key = Setting::prompt_key(generator.id());

        match prompt.map(str::trim) {
            Some("") => return Err(Error::EmptyPrompt),
            Some(prompt) => Setting::put(&self.db, &key, prompt).await?,
            None => Setting::forget(&self.db, &key).await?,
        }
        self.prompt_setting(generator).await
    }

    pub async fn prompt_settings(&self) -> Result<Vec<PromptSetting>> {
        let mut settings = Vec::new();
        for generator in &self.generators {
            settings.push(self.prompt_setting(generator.as_ref()).await?);
        }
        Ok(settings)
    }

    async fn prompt_setting(&self, generator: &dyn Generator) -> Result<PromptSetting> {
        let prompt = self.system_prompt(generator).await?;
        let is_custom = prompt != generator.system_prompt();
        Ok(PromptSetting {
            generator: generator.id(),
            prompt,
            built_in: generator.system_prompt(),
            is_custom,
            enabled: self.is_enabled(generator).await?,
        })
    }

    pub async fn save_enabled(&self, generator_id: &str, enabled: bool) -> Result<PromptSetting> {
        let generator = self.generators(&[generator_id.to_owned()])?[0];
        Setting::put(&self.db, &Setting::enabled_key(generator.id()), &enabled.to_string()).await?;
        self.prompt_setting(generator).await
    }

    pub async fn prompt_setting_for(&self, generator_id: &str) -> Result<PromptSetting> {
        self.prompt_setting(self.generators(&[generator_id.to_owned()])?[0])
            .await
    }

    pub async fn is_enabled(&self, generator: &dyn Generator) -> Result<bool> {
        let saved = Setting::get(&self.db, &Setting::enabled_key(generator.id())).await?;
        Ok(saved.map_or(generator.enabled_by_default(), |v| v == "true"))
    }

    /// What a run does: the named generators, or the enabled ones when none are named.
    pub async fn generators_to_run(&self, ids: &[String]) -> Result<Vec<&dyn Generator>> {
        let mut chosen = Vec::new();
        for generator in self.generators(ids)? {
            if !ids.is_empty() || self.is_enabled(generator).await? {
                chosen.push(generator);
            }
        }
        Ok(chosen)
    }

    /// The saved custom prompt for a generator, or its built-in one.
    pub async fn system_prompt(&self, generator: &dyn Generator) -> Result<String> {
        let custom = Setting::get(&self.db, &Setting::prompt_key(generator.id())).await?;
        Ok(custom.unwrap_or_else(|| generator.system_prompt().to_owned()))
    }

    /// The requested generators in registration order; all of them when none are named.
    pub fn generators(&self, ids: &[String]) -> Result<Vec<&dyn Generator>> {
        if let Some(unknown) = ids
            .iter()
            .find(|id| !self.generators.iter().any(|g| g.id() == id.as_str()))
        {
            return Err(Error::UnknownGenerator(unknown.clone()));
        }

        Ok(self
            .generators
            .iter()
            .filter(|g| ids.is_empty() || ids.iter().any(|id| id == g.id()))
            .map(|g| g.as_ref())
            .collect())
    }
}
