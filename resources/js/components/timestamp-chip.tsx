import { clock, spokenClock } from "@/lib/format";

/** Every generated item carries one, so each claim can be checked against the transcript. */
export function TimestampChip({ ms }: { ms: number }) {
  return (
    <span
      className="inline-flex h-5 shrink-0 items-center rounded-sm px-[5px] font-mono text-[11.5px] font-medium tabular-nums text-primary"
      aria-label={`At ${spokenClock(ms)}`}
      title={`start_ms ${ms}`}
    >
      {clock(ms)}
    </span>
  );
}
