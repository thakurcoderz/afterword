import { CopyButton } from "@/components/copy-button";
import { SheetHead, SheetList, SheetRow, Sheet } from "@/components/sheet";

type Entry = { text: string; start_ms: number };
export type WorklogOutput = { entries: Entry[] };

export function Worklog({ output }: { output: WorklogOutput }) {
  return (
    <Sheet>
      <SheetHead title="Worklog entry">
        <CopyButton text={output.entries.map((e) => `- ${e.text}`).join("\n")} />
      </SheetHead>
      <SheetList>
        {output.entries.map((entry) => (
          <SheetRow key={`${entry.start_ms}-${entry.text}`} ms={entry.start_ms}>
            <p>{entry.text}</p>
          </SheetRow>
        ))}
      </SheetList>
    </Sheet>
  );
}
