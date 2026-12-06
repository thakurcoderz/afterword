import { CopyButton } from "@/components/copy-button";
import { TimestampChip } from "@/components/timestamp-chip";
import { Card, CardAction, CardContent, CardHeader, CardTitle } from "@/components/ui/card";

type Entry = { text: string; start_ms: number };
export type WorklogOutput = { entries: Entry[] };

export function Worklog({ output }: { output: WorklogOutput }) {
  return (
    <Card className="gap-0 py-0">
      <CardHeader className="border-b px-4 py-3 [.border-b]:pb-3">
        <CardTitle className="text-base font-semibold">Worklog entry</CardTitle>
        <CardAction>
          <CopyButton text={output.entries.map((e) => `- ${e.text}`).join("\n")} />
        </CardAction>
      </CardHeader>
      <CardContent className="px-0">
        <ul className="selectable divide-y">
          {output.entries.map((entry) => (
            <li key={`${entry.start_ms}-${entry.text}`} className="flex items-baseline gap-1.5 px-4 py-2.5">
              <TimestampChip ms={entry.start_ms} />
              <p>{entry.text}</p>
            </li>
          ))}
        </ul>
      </CardContent>
    </Card>
  );
}
