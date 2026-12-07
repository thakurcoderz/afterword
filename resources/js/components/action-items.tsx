import { CopyButton } from "@/components/copy-button";
import { SheetHead, SheetList, SheetRow, Sheet } from "@/components/sheet";
import { clock } from "@/lib/format";

type Item = { text: string; due: string | null; start_ms: number; owner?: string };
export type ActionItemsOutput = { mine: Item[]; theirs: Item[] };

export function ActionItems({ output }: { output: ActionItemsOutput }) {
  return (
    <Sheet>
      <SheetHead title="Action items">
        <CopyButton text={asText(output)} label="Copy all" />
      </SheetHead>
      <Group title="Mine" items={output.mine} owner="mine" />
      <Group title="Theirs" items={output.theirs} owner="theirs" />
    </Sheet>
  );
}

/** Ownership is drawn in the margin rule itself: accent for mine, warm grey for theirs. */
function Group({ title, items, owner }: { title: string; items: Item[]; owner: "mine" | "theirs" }) {
  return (
    <section>
      <SheetHead title={title} level={3}>
        {items.length > 0 && <CopyButton quiet text={[title, ...items.map(line)].join("\n")} />}
      </SheetHead>
      <SheetList>
        {items.length === 0 && (
          <SheetRow>
            <p className="text-muted-foreground">None</p>
          </SheetRow>
        )}
        {items.map((item) => (
          <SheetRow key={`${item.start_ms}-${item.text}`} ms={item.start_ms} owner={owner}>
            <p>
              {item.owner && <span className="font-medium">{item.owner}: </span>}
              {item.text}
            </p>
            {item.due && <p className="text-[12px] text-muted-foreground">Due {item.due}</p>}
          </SheetRow>
        ))}
      </SheetList>
    </section>
  );
}

function line(i: Item): string {
  return `- [${clock(i.start_ms)}] ${i.owner ? `${i.owner}: ` : ""}${i.text}${i.due ? ` (due ${i.due})` : ""}`;
}

function asText({ mine, theirs }: ActionItemsOutput): string {
  return [`Mine`, ...mine.map(line), ``, `Theirs`, ...theirs.map(line)].join("\n");
}
