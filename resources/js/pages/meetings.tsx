import { Play, RefreshCw, Search, Settings as SettingsIcon, X } from "lucide-react";
import { useEffect, useMemo, useState } from "react";

import { ActionItems, type ActionItemsOutput } from "@/components/action-items";
import { CommandPalette } from "@/components/command-palette";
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
    settings.show().then((s) => setModel(s.model), setError);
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

  return (
    <div className="flex h-screen">
      <aside className="flex w-60 shrink-0 flex-col border-r bg-sidebar max-[759px]:hidden">
        <header className="flex h-12 items-center justify-between px-3">
          <span className="font-semibold">Afterword</span>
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
        <div className="mx-auto max-w-[720px] px-6 py-6">
          {error && <p className="mb-4 rounded-lg border border-destructive/30 px-3 py-2 text-destructive">{error}</p>}
          {detail ? (
            <MeetingView detail={detail} model={model} running={running} onRun={run} />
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
              <span className="truncate text-[12px] text-muted-foreground">
                {time(row.created_at_ms)} · {row.app ?? "Unknown"} · {minutes(row.duration_ms)}
                {row.generators.length > 0 && ` · ✓ ${row.generators.join(", ")}`}
              </span>
            </button>
          ))}
        </section>
      ))}
    </nav>
  );
}

function MeetingView({ detail, model, running, onRun }: { detail: MeetingDetail; model: string; running: boolean; onRun: () => void }) {
  const { meeting, runs } = detail;
  const actions = runs.find((r) => r.generator === "actions");
  const summary = runs.find((r) => r.generator === "summary");
  const summaryOutput = summary?.output as SummaryOutput | undefined;
  const email = runs.find((r) => r.generator === "email");
  const worklog = runs.find((r) => r.generator === "worklog");
  const empty = (what: string) => (
    <p className="rounded-lg bg-muted px-4 py-6 text-center text-muted-foreground">
      No {what} yet. Run sends the transcript to {model || "the model"}.
    </p>
  );
  const isComplete = meeting.status === "complete" && meeting.ended_at_ms !== null;

  return (
    <article>
      <header className="mb-5">
        <h1 className="selectable text-[20px] leading-tight font-semibold tracking-[-0.01em]">{detail.display_title}</h1>
        <p className="mt-1 text-[12px] text-muted-foreground">
          {day(meeting.created_at_ms)} {time(meeting.created_at_ms)} · {meeting.app ?? "Unknown"} · {minutes(meeting.duration_ms)}
        </p>
        <div className="mt-3 flex items-center gap-2">
          <Button size="sm" onClick={onRun} disabled={running || !isComplete}>
            <Play />
            {running ? "Running…" : runs.length > 0 ? "Run again" : "Run"}
          </Button>
          {model && <PrivacyBadge model={model} />}
        </div>

      </header>

      <Tabs defaultValue="summary">
        <TabsList variant="line" className="mb-4 w-full justify-start border-b">
          <TabsTrigger value="summary" className="flex-none">Summary</TabsTrigger>
          <TabsTrigger value="actions" className="flex-none">Action items</TabsTrigger>
          <TabsTrigger value="email" className="flex-none">Email</TabsTrigger>
          <TabsTrigger value="worklog" className="flex-none">Worklog</TabsTrigger>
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
            <div className="rounded-lg bg-muted px-4 py-6 text-center text-muted-foreground">
              {meeting.notes?.summary && <p className="selectable mb-3 text-foreground">{meeting.notes.summary}</p>}
              <p>No detailed summary yet. Run sends the transcript to {model || "the model"}.</p>
            </div>
          )}
        </TabsContent>
        <TabsContent value="actions">
          {actions ? (
            <ActionItems output={actions.output as ActionItemsOutput} />
          ) : (
            <p className="rounded-lg bg-muted px-4 py-6 text-center text-muted-foreground">
              No action items yet. Run sends the transcript to {model || "the model"}.
            </p>
          )}
        </TabsContent>
      </Tabs>
    </article>
  );
}
