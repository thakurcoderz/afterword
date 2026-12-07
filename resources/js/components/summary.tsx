import { CopyButton } from "@/components/copy-button";
import { SheetHead, SheetList, SheetRow, Sheet } from "@/components/sheet";
import { clock } from "@/lib/format";

type Point = { text: string; start_ms: number };
export type SummaryOutput = {
  title: string;
  overview: string;
  key_points?: Point[];
  decisions?: Point[];
  open_questions?: Point[];
  sections?: { heading: string; points: Point[] }[];
};

export function Summary({ output }: { output: SummaryOutput }) {
  const sections = output.sections ?? [];
  return (
    <Sheet>
      <SheetHead title="Overview">
        <CopyButton text={asText(output)} label="Copy summary" />
      </SheetHead>
      <SheetList>
        <SheetRow>
          <p className="max-w-[65ch] leading-[1.6]">{output.overview}</p>
        </SheetRow>
      </SheetList>

      <PointsSection title="Key points" points={output.key_points} />
      <PointsSection title="Decisions" points={output.decisions} />
      <PointsSection title="Open questions" points={output.open_questions} />

      {sections.length > 0 && (
        <section>
          <SheetHead title="Discussion">
            <CopyButton quiet text={sections.flatMap((s) => pointsText(s.heading, s.points)).join("\n").trim()} />
          </SheetHead>
          {sections.map((section) => (
            <section key={section.heading}>
              <SheetHead title={section.heading} level={3} />
              <PointList points={section.points} />
            </section>
          ))}
        </section>
      )}
    </Sheet>
  );
}

function PointsSection({ title, points }: { title: string; points?: Point[] }) {
  if (!points || points.length === 0) return null;

  return (
    <section>
      <SheetHead title={title}>
        <CopyButton quiet text={pointsText(title, points).join("\n").trim()} />
      </SheetHead>
      <PointList points={points} />
    </section>
  );
}

function PointList({ points }: { points: Point[] }) {
  return (
    <SheetList>
      {points.map((point) => (
        <SheetRow key={`${point.start_ms}-${point.text}`} ms={point.start_ms}>
          <p>{point.text}</p>
        </SheetRow>
      ))}
    </SheetList>
  );
}

/** A heading and its points as paste-ready lines, with timestamps so readers can check them. */
function pointsText(title: string, points?: Point[]): string[] {
  return points && points.length > 0 ? [``, title, ...points.map((p) => `- [${clock(p.start_ms)}] ${p.text}`)] : [];
}

function asText(o: SummaryOutput): string {
  return [
    o.title,
    ``,
    o.overview,
    ...pointsText("Key points", o.key_points),
    ...pointsText("Decisions", o.decisions),
    ...pointsText("Open questions", o.open_questions),
    ...(o.sections ?? []).flatMap((s) => pointsText(s.heading, s.points)),
  ].join("\n");
}
