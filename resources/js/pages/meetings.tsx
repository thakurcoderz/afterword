import { Check, Play, RefreshCw, Search, Settings as SettingsIcon, X } from "lucide-react";
import { useEffect, useMemo, useState } from "react";

import { ActionItems, type ActionItemsOutput } from "@/components/action-items";
import { CommandPalette } from "@/components/command-palette";
import { SheetList, SheetRow, Sheet } from "@/components/sheet";
import { FollowUpEmail, type EmailOutput } from "@/components/follow-up-email";
import { PrivacyBadge } from "@/components/privacy-badge";
import { Summary, type SummaryOutput } from "@/components/summary";
import { Worklog, type WorklogOutput } from "@/components/worklog";
import { Button } from "@/components/ui/button";
import { Tabs, TabsContent, TabsList, TabsTrigger } from "@/components/ui/tabs";
import * as generatorRuns from "@/handlers/generator_runs";
import * as meetings from "@/handlers/meetings";
import type { MeetingDetail, MeetingRow } from "@/handlers/meetings";
import * as settings from "@/handlers/settings";
import { type Filter, describe, isActive, matches, noFilter } from "@/lib/filter";
import { day, minutes, time } from "@/lib/format";
import { cn } from "@/lib/utils";

export default function Meetings({ onSettings }: { onSettings: () => void }) {
  const [rows, setRows] = useState<MeetingRow[]>([]);
  const [selected, setSelected] = useState<string | null>(null);
  const [detail, setDetail] = useState<MeetingDetail | null>(null);
  const [model, setModel] = useState("");
  const [enabled, setEnabled] = useState<string[]>(["summary", "actions"]);
  const [running, setRunning] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [paletteOpen, setPaletteOpen] = useState(false);
  const [filter, setFilter] = useState<Filter>(noFilter);
  const [refreshing, setRefreshing] = useState(false);
  const visibleRows = useMemo(() => rows.filter((row) => matches(filter, row)), [rows, filter]);

  useEffect(() => {
    function onKey(e: KeyboardEvent) {
      if ((e.metaKey || e.ctrlKey) && e.key.toLowerCase() === "k") {
        e.preventDefault();
        setPaletteOpen((open) => !open);
      }
    }
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, []);

  function select(id: string) {
    // Never leave the chosen meeting hidden behind a filter.
    const row = rows.find((r) => r.id === id);
    if (row && !matches(filter, row)) setFilter(noFilter);
    setSelected(id);
  }

  useEffect(() => {
    meetings.index().then((list) => {
      setRows(list);
      setSelected((current) => current ?? list[0]?.id ?? null);
    }, setError);
    settings.show().then((s) => {
      setModel(s.model);
      setEnabled(s.prompts.filter((p) => p.enabled).map((p) => p.generator));
    }, setError);
  }, []);

  useEffect(() => {
    if (!selected) return;
    setError(null);
    meetings.show(selected).then(setDetail, setError);
  }, [selected]);

  // Re-reads Hex's folder: picks up new calls, and live calls that have since finished.
  async function refresh() {
    setRefreshing(true);
    setError(null);
    try {
      const list = await meetings.index();
      setRows(list);
      setSelected((current) => current ?? list[0]?.id ?? null);
      if (selected) setDetail(await meetings.show(selected));
    } catch (e) {
      setError(String(e));
    } finally {
      setRefreshing(false);
    }
  }

  async function run() {
    if (!selected) return;
    setRunning(true);
    setError(null);
    try {
      await generatorRuns.store(selected);
      setDetail(await meetings.show(selected));
      setRows(await meetings.index());
    } catch (e) {
      setError(String(e));
    } finally {
      setRunning(false);
    }
  }

  const tools = (
    <div className="flex gap-0.5">
      <Button
        variant="ghost"
        size="icon-sm"
        aria-label="Refresh meetings"
        title="Refresh meetings"
        onClick={refresh}
        disabled={refreshing}
      >
        <RefreshCw className={refreshing ? "animate-spin motion-reduce:animate-none" : undefined} />
      </Button>
      <Button variant="ghost" size="icon-sm" aria-label="Settings" onClick={onSettings}>
        <SettingsIcon />
      </Button>
    </div>
  );

  return (
    <div className="flex h-screen">
      <aside className="flex w-60 shrink-0 flex-col border-r bg-sidebar max-[759px]:hidden">
        <header className="flex h-12 items-center justify-between px-3">
          <span className="font-semibold">Afterword</span>
          {tools}
        </header>
        <div className="px-2">
          <Button
            variant="outline"
            size="sm"
            className="w-full justify-start text-muted-foreground"
            onClick={() => setPaletteOpen(true)}
          >
            <Search />
            Search and filter
            <kbd className="ml-auto font-sans text-xs text-muted-foreground">⌘K</kbd>
          </Button>
          {isActive(filter) && (
            <div className="mt-2 flex items-center gap-1 rounded-md bg-sidebar-accent py-0.5 pr-0.5 pl-2 text-xs font-medium text-sidebar-accent-foreground">
              <span className="truncate">{describe(filter)}</span>
              <span className="ml-auto shrink-0 text-muted-foreground">{visibleRows.length}</span>
              <Button variant="ghost" size="icon-xs" aria-label="Clear filter" onClick={() => setFilter(noFilter)}>
                <X />
              </Button>
            </div>
          )}
        </div>
        <MeetingList rows={visibleRows} selected={selected} onSelect={select} />
        <CommandPalette
          open={paletteOpen}
          onOpenChange={setPaletteOpen}
          rows={rows}
          filter={filter}
          onSelect={select}
          onFilter={setFilter}
        />
      </aside>

      <main className="min-w-0 flex-1 overflow-y-auto">
        {/* Under 760px the sidebar hides, so its controls move to a top bar; ⌘K reaches every meeting. */}
        <header className="sticky top-0 z-10 flex h-12 items-center gap-2 border-b bg-background px-3 min-[760px]:hidden">
          <span className="font-semibold">Afterword</span>
          <Button variant="outline" size="sm" className="ml-auto text-muted-foreground" onClick={() => setPaletteOpen(true)}>
            <Search />
            Search and filter
            <kbd className="font-sans text-xs text-muted-foreground">⌘K</kbd>
          </Button>
          {tools}
        </header>
        <div className="mx-auto max-w-[720px] px-6 py-6">
          {error && <p className="mb-4 rounded-lg border border-destructive/30 px-3 py-2 text-destructive">{error}</p>}
          {detail ? (
            <MeetingView detail={detail} model={model} enabled={enabled} running={running} onRun={run} />
          ) : (
            <p className="text-muted-foreground">Select a meeting.</p>
          )}
        </div>
      </main>
    </div>
  );
}

function MeetingList({ rows, selected, onSelect }: { rows: MeetingRow[]; selected: string | null; onSelect: (id: string) => void }) {
  const days = useMemo(() => {
    const groups = new Map<string, MeetingRow[]>();
    for (const row of rows) groups.set(day(row.created_at_ms), [...(groups.get(day(row.created_at_ms)) ?? []), row]);
    return [...groups];
  }, [rows]);

  return (
    <nav className="flex-1 overflow-y-auto px-2 pb-3" aria-label="Meetings">
      {days.map(([label, group]) => (
        <section key={label} className="mt-3">
          <h2 className="px-2 pb-1 text-xs font-medium text-muted-foreground">{label}</h2>
          {group.map((row) => (
            <button
              key={row.id}
              onClick={() => onSelect(row.id)}
              aria-current={row.id === selected}
              className={cn(
                "flex w-full flex-col rounded-md px-2 py-1.5 text-left outline-none hover:bg-background focus-visible:ring-2 focus-visible:ring-ring",
                row.id === selected && "bg-sidebar-accent hover:bg-sidebar-accent",
              )}
            >
              <span className={cn("truncate font-medium", row.id === selected && "text-sidebar-accent-foreground")}>
                {row.display_title}
              </span>
              <span className="flex items-center gap-2 text-[12px] text-muted-foreground">
                <span className="tabular-nums">{time(row.created_at_ms)}</span>
                <span className="shrink-0">{row.app ?? "Unknown"}</span>
                {row.generators.length > 0 && (
                  <span className="flex min-w-0 items-center gap-1" title={row.generators.join(", ")}>
                    <Check className="size-3.5 shrink-0" aria-label="Run:" />
                    <span className="truncate">{row.generators.join(", ")}</span>
                  </span>
                )}
                <span className="ml-auto shrink-0 tabular-nums">{minutes(row.duration_ms)}</span>
              </span>
            </button>
          ))}
        </section>
      ))}
    </nav>
  );
}

const TABS = [
  { id: "summary", label: "Summary" },
  { id: "actions", label: "Action items" },
  { id: "email", label: "Email" },
  { id: "worklog", label: "Worklog" },
];

function MeetingView({
  detail,
  model,
  enabled,
  running,
  onRun,
}: {
  detail: MeetingDetail;
  model: string;
  enabled: string[];
  running: boolean;
  onRun: () => void;
}) {
  const { meeting, runs } = detail;
  const actions = runs.find((r) => r.generator === "actions");
  const summary = runs.find((r) => r.generator === "summary");
  const summaryOutput = summary?.output as SummaryOutput | undefined;
  const email = runs.find((r) => r.generator === "email");
  const worklog = runs.find((r) => r.generator === "worklog");
  const empty = (what: string) => (
    <Sheet>
      <SheetList>
        <SheetRow>
          <p className="text-muted-foreground">No {what} yet. Run sends the transcript to {model || "the model"}.</p>
        </SheetRow>
      </SheetList>
    </Sheet>
  );
  const isComplete = meeting.status === "complete" && meeting.ended_at_ms !== null;
  // Switched-off generators keep their tab while this meeting still has their output.
  const tabs = TABS.filter((t) => enabled.includes(t.id) || runs.some((r) => r.generator === t.id));

  return (
    <article>
      <header className="mb-4 flex flex-wrap items-end gap-x-6 gap-y-3">
        <div className="min-w-0 grow basis-64">
          <h1 className="selectable text-[20px]">{detail.display_title}</h1>
          <p className="mt-1 flex flex-wrap gap-x-3 text-[12px] text-muted-foreground">
            <span className="tabular-nums">
              {day(meeting.created_at_ms)} {time(meeting.created_at_ms)}
            </span>
            <span>{meeting.app ?? "Unknown"}</span>
            <span className="tabular-nums">{minutes(meeting.duration_ms)}</span>
          </p>
        </div>
        {/* The badge sits beside Run: a cloud model is visible before the transcript leaves. */}
        <div className="flex items-center gap-2">
          {model && <PrivacyBadge model={model} />}
          <Button size="sm" onClick={onRun} disabled={running || !isComplete}>
            <Play />
            {running ? "Running…" : runs.length > 0 ? "Run again" : "Run"}
          </Button>
        </div>
      </header>

      {/* Keyed on the tab set so the selection resets when a tab it pointed at goes away. */}
      <Tabs key={tabs.map((t) => t.id).join()} defaultValue={tabs[0]?.id}>
        <TabsList variant="line" className="mb-4 w-full justify-start border-b">
          {tabs.map((t) => (
            <TabsTrigger key={t.id} value={t.id} className="flex-none">
              {t.label}
            </TabsTrigger>
          ))}
        </TabsList>
        <TabsContent value="email">
          {email ? <FollowUpEmail output={email.output as EmailOutput} /> : empty("follow-up email")}
        </TabsContent>
        <TabsContent value="worklog">
          {worklog ? <Worklog output={worklog.output as WorklogOutput} /> : empty("worklog entry")}
        </TabsContent>
        <TabsContent value="summary">
          {summaryOutput ? (
            <Summary output={summaryOutput} />
          ) : (
            <Sheet>
              <SheetList>
                {meeting.notes?.summary && (
                  <SheetRow>
                    <p className="max-w-[65ch] leading-[1.6]">{meeting.notes.summary}</p>
                  </SheetRow>
                )}
                <SheetRow>
                  <p className="text-muted-foreground">No detailed summary yet. Run sends the transcript to {model || "the model"}.</p>
                </SheetRow>
              </SheetList>
            </Sheet>
          )}
        </TabsContent>
        <TabsContent value="actions">
          {actions ? <ActionItems output={actions.output as ActionItemsOutput} /> : empty("action items")}
        </TabsContent>
      </Tabs>
    </article>
  );
}
