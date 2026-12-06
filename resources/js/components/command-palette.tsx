import { Check, FileText, ListFilter, MessageSquareText } from "lucide-react";
import { useEffect, useState } from "react";

import { TimestampChip } from "@/components/timestamp-chip";
import { Command, CommandDialog, CommandEmpty, CommandGroup, CommandInput, CommandItem, CommandList } from "@/components/ui/command";
import type { MeetingRow } from "@/handlers/meetings";
import * as searches from "@/handlers/searches";
import type { TranscriptHit } from "@/handlers/searches";
import { type Filter, noFilter } from "@/lib/filter";
import { day, time } from "@/lib/format";

type Props = {
  open: boolean;
  onOpenChange: (open: boolean) => void;
  rows: MeetingRow[];
  filter: Filter;
  onSelect: (id: string) => void;
  onFilter: (filter: Filter) => void;
};

export function CommandPalette({ open, onOpenChange, rows, filter, onSelect, onFilter }: Props) {
  const [query, setQuery] = useState("");
  const [hits, setHits] = useState<TranscriptHit[]>([]);
  const q = query.trim().toLowerCase();

  // Transcript search reads every file, so wait for a pause in typing.
  useEffect(() => {
    if (q.length < 2) {
      setHits([]);
      return;
    }
    const timer = setTimeout(() => searches.index(q).then(setHits, () => setHits([])), 250);
    return () => clearTimeout(timer);
  }, [q]);

  const byId = new Map(rows.map((row) => [row.id, row]));
  const meetings = rows
    .filter((row) => !q || `${row.display_title} ${row.app ?? ""} ${day(row.created_at_ms)}`.toLowerCase().includes(q))
    .slice(0, 8);
  const sources = [...new Set(rows.map((row) => row.app).filter((app): app is string => Boolean(app)))].sort();
  const filters: [string, Filter][] = [
    ["All meetings", noFilter],
    ...sources.map((source): [string, Filter] => [`Only ${source}`, { ...filter, source }]),
    ["Not run yet", { ...filter, outputs: "none" }],
    ["Already run", { ...filter, outputs: "some" }],
  ];
  const visibleFilters = filters.filter(([label]) => !q || label.toLowerCase().includes(q));

  function close() {
    onOpenChange(false);
    setQuery("");
  }

  return (
    <CommandDialog open={open} onOpenChange={(next) => (next ? onOpenChange(true) : close())} title="Search meetings" description="Search titles and transcripts, or filter the list">
      <Command shouldFilter={false}>
        <CommandInput placeholder="Search titles and transcripts…" value={query} onValueChange={setQuery} />
        <CommandList className="max-h-[420px]">
          <CommandEmpty>{q.length < 2 ? "Type to search." : "No matches."}</CommandEmpty>

          {meetings.length > 0 && (
            <CommandGroup heading="Meetings">
              {meetings.map((row) => (
                <CommandItem key={row.id} value={`meeting-${row.id}`} onSelect={() => (onSelect(row.id), close())}>
                  <FileText />
                  <span className="truncate">{row.display_title}</span>
                  <span className="ml-auto shrink-0 text-[12px] text-muted-foreground">
                    {day(row.created_at_ms)} {time(row.created_at_ms)}
                  </span>
                </CommandItem>
              ))}
            </CommandGroup>
          )}

          {hits.length > 0 && (
            <CommandGroup heading="In transcripts">
              {hits.map((hit) => (
                <CommandItem
                  key={`${hit.meeting_id}-${hit.start_ms}`}
                  value={`hit-${hit.meeting_id}-${hit.start_ms}`}
                  onSelect={() => (onSelect(hit.meeting_id), close())}
                  className="items-start"
                >
                  <MessageSquareText className="mt-0.5" />
                  <div className="min-w-0 flex-1">
                    <p className="truncate font-medium">{byId.get(hit.meeting_id)?.display_title ?? hit.meeting_id}</p>
                    <p className="flex items-baseline gap-1 text-[12px] text-muted-foreground">
                      <TimestampChip ms={hit.start_ms} />
                      <span className="shrink-0">{hit.speaker}:</span>
                      <Snippet text={hit.text} query={q} />
                    </p>
                  </div>
                </CommandItem>
              ))}
            </CommandGroup>
          )}

          {visibleFilters.length > 0 && (
            <CommandGroup heading="Filter">
              {visibleFilters.map(([label, next]) => {
                const isCurrent = next.source === filter.source && next.outputs === filter.outputs;
                return (
                  <CommandItem key={label} value={`filter-${label}`} onSelect={() => (onFilter(next), close())}>
                    <ListFilter />
                    {label}
                    {isCurrent && <Check className="ml-auto" />}
                  </CommandItem>
                );
              })}
            </CommandGroup>
          )}
        </CommandList>
      </Command>
    </CommandDialog>
  );
}

/** The matched words with a little context, so long transcript lines stay on one row. */
function Snippet({ text, query }: { text: string; query: string }) {
  const at = text.toLowerCase().indexOf(query);
  if (at < 0) return <span className="truncate">{text}</span>;

  const start = Math.max(0, at - 40);
  return (
    <span className="truncate">
      {start > 0 && "…"}
      {text.slice(start, at)}
      <mark className="rounded-sm bg-accent px-0.5 text-accent-foreground">{text.slice(at, at + query.length)}</mark>
      {text.slice(at + query.length)}
    </span>
  );
}
