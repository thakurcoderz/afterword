import { ArrowLeft } from "lucide-react";
import { useEffect, useState } from "react";

import { Button } from "@/components/ui/button";
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from "@/components/ui/select";
import { Textarea } from "@/components/ui/textarea";
import * as prompts from "@/handlers/prompts";
import type { PromptSetting } from "@/handlers/prompts";
import * as settings from "@/handlers/settings";
import type { Settings as SettingsData } from "@/handlers/settings";

const HINTS: Record<string, string> = {
  "claude-haiku-5-5": "cheapest",
  "claude-sonnet-5-5": "balanced",
  "claude-opus-5-5": "most capable",
};

const LABELS: Record<string, string> = { summary: "Summary", actions: "Action items", email: "Follow-up email", worklog: "Worklog" };

export default function Settings({ onClose }: { onClose: () => void }) {
  const [data, setData] = useState<SettingsData | null>(null);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    settings.show().then(setData, setError);
  }, []);

  async function changeModel(model: string) {
    setError(null);
    settings.update({ model }).then(setData, (e) => setError(String(e)));
  }

  return (
    <div className="h-screen overflow-y-auto">
      <div className="mx-auto max-w-[720px] px-6 py-6">
        <header className="mb-6 flex items-center gap-2">
          <Button variant="ghost" size="icon-sm" aria-label="Back to meetings" onClick={onClose}>
            <ArrowLeft />
          </Button>
          <h1 className="text-[20px] font-semibold tracking-[-0.01em]">Settings</h1>
        </header>
        {error && <p className="mb-4 rounded-lg border border-destructive/30 px-3 py-2 text-destructive">{error}</p>}

        {data && (
          <div className="grid grid-cols-[9rem_minmax(0,1fr)] gap-x-6 max-[759px]:grid-cols-1">
            <h2 className="pt-1 text-base max-[759px]:mb-3">Model</h2>
            <section className="pb-6">
              <label className="mb-1 block text-xs font-medium text-muted-foreground" htmlFor="model">
                Default model for runs
              </label>
              <Select value={data.model} onValueChange={changeModel}>
                <SelectTrigger id="model" size="sm" className="w-80 max-w-full font-mono">
                  <SelectValue />
                </SelectTrigger>
                <SelectContent>
                  {[...new Set([data.model, ...data.models])].map((id) => (
                    <SelectItem key={id} value={id} className="font-mono">
                      {id}
                      {HINTS[id] && <span className="ml-2 font-sans text-muted-foreground">{HINTS[id]}</span>}
                    </SelectItem>
                  ))}
                </SelectContent>
              </Select>
              <p className="mt-2 text-[12px] text-cloud">Claude models send the transcript to Anthropic.</p>
            </section>

            <hr className="col-span-full mb-6" />
            <h2 className="pt-1 text-base max-[759px]:mb-3">Prompts</h2>
            <section>
              {data.prompts.map((p) => (
                <PromptEditor key={p.generator} setting={p} onError={setError} />
              ))}
            </section>
          </div>
        )}
      </div>
    </div>
  );
}

function PromptEditor({ setting, onError }: { setting: PromptSetting; onError: (e: string) => void }) {
  const [saved, setSaved] = useState(setting);
  const [draft, setDraft] = useState(setting.prompt);

  async function save(next: Promise<PromptSetting>) {
    try {
      const result = await next;
      setSaved(result);
      setDraft(result.prompt);
    } catch (e) {
      onError(String(e));
    }
  }

  return (
    <div className="mb-8 last:mb-0">
      <div className="mb-1.5 flex items-baseline gap-3">
        <label className="font-medium" htmlFor={`prompt-${setting.generator}`}>
          {LABELS[setting.generator] ?? setting.generator} system prompt
        </label>
        <span className={saved.is_custom ? "text-[12px] text-primary" : "text-[12px] text-muted-foreground"}>
          {saved.is_custom ? "Custom prompt" : "Built-in prompt"}
        </span>
      </div>
      <Textarea
        id={`prompt-${setting.generator}`}
        value={draft}
        onChange={(e) => setDraft(e.target.value)}
        className="selectable min-h-60 resize-y bg-muted font-mono text-[12px] leading-[1.55]"
      />
      <div className="mt-2 flex items-center justify-end gap-2">
        <Button
          variant="outline"
          size="sm"
          disabled={!saved.is_custom}
          onClick={() => save(prompts.destroy(setting.generator))}
        >
          Reset to built-in
        </Button>
        <Button
          size="sm"
          disabled={draft.trim() === saved.prompt.trim()}
          onClick={() => save(prompts.update({ generator: setting.generator, prompt: draft }))}
        >
          Save prompt
        </Button>
      </div>
    </div>
  );
}
