import { CopyButton } from "@/components/copy-button";
import { TimestampChip } from "@/components/timestamp-chip";
import { Card, CardAction, CardContent, CardHeader, CardTitle } from "@/components/ui/card";
import { clock } from "@/lib/format";
import { cn } from "@/lib/utils";

type Item = { text: string; due: string | null; start_ms: number; owner?: string };
export type ActionItemsOutput = { mine: Item[]; theirs: Item[] };

export function ActionItems({ output }: { output: ActionItemsOutput }) {
  return (
    <Card className="gap-0 py-0">
      <CardHeader className="border-b px-4 py-3 [.border-b]:pb-3">
        <CardTitle className="text-base font-semibold">Action items</CardTitle>
        <CardAction>
          <CopyButton text={asText(output)} label="Copy all" />
        </CardAction>
      </CardHeader>
      <CardContent className="px-0">
        <Group title="Mine" items={output.mine} mine />
        <Group title="Theirs" items={output.theirs} />
      </CardContent>
    </Card>
  );
}

function Group({ title, items, mine = false }: { title: string; items: Item[]; mine?: boolean }) {
  return (
    <section>
      <div className="flex items-center justify-between px-4 pt-3 pb-1">
        <h3 className="font-medium">{title}</h3>
        {items.length > 0 && <CopyButton text={[title, ...items.map(line)].join("\n")} />}
      </div>
      {items.length === 0 && <p className="px-4 pb-3 text-muted-foreground">None</p>}
      <ul className="selectable divide-y">
        {items.map((item) => (
          <li key={`${item.start_ms}-${item.text}`} className="group flex gap-3 px-4 py-2.5">
            <span aria-hidden className={cn("w-0.5 shrink-0 rounded-full", mine ? "bg-primary" : "bg-theirs")} />
            <div className="min-w-0 flex-1">
              <div className="flex items-baseline gap-1.5">
                <TimestampChip ms={item.start_ms} />
                <p>
                  {item.owner && <span className="font-medium">{item.owner}: </span>}
                  {item.text}
                </p>
              </div>
              {item.due && <p className="pl-[3.25rem] text-[12px] text-muted-foreground">Due {item.due}</p>}
            </div>
          </li>
        ))}
      </ul>
    </section>
  );
}

function line(i: Item): string {
  return `- [${clock(i.start_ms)}] ${i.owner ? `${i.owner}: ` : ""}${i.text}${i.due ? ` (due ${i.due})` : ""}`;
}

function asText({ mine, theirs }: ActionItemsOutput): string {
  return [`Mine`, ...mine.map(line), ``, `Theirs`, ...theirs.map(line)].join("\n");
}
