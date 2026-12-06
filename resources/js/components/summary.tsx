import { CopyButton } from "@/components/copy-button";
import { TimestampChip } from "@/components/timestamp-chip";
import { Card, CardAction, CardContent, CardHeader, CardTitle } from "@/components/ui/card";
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
  return (
    <div className="flex flex-col gap-4">
      <Card className="gap-0 py-0">
        <CardHeader className="border-b px-4 py-3 [.border-b]:pb-3">
          <CardTitle className="text-base font-semibold">Overview</CardTitle>
          <CardAction>
            <CopyButton text={asText(output)} label="Copy summary" />
          </CardAction>
        </CardHeader>
        <CardContent className="selectable px-4 py-3">
          <p>{output.overview}</p>
        </CardContent>
      </Card>

      <PointsCard title="Key points" points={output.key_points} />
      <PointsCard title="Decisions" points={output.decisions} />
      <PointsCard title="Open questions" points={output.open_questions} />

      {(output.sections ?? []).length > 0 && (
        <Card className="gap-0 py-0">
          <CardHeader className="border-b px-4 py-3 [.border-b]:pb-3">
            <CardTitle className="text-base font-semibold">Discussion</CardTitle>
            <CardAction>
              <CopyButton text={output.sections!.flatMap((s) => pointsText(s.heading, s.points)).join("\n").trim()} />
            </CardAction>
          </CardHeader>
          <CardContent className="px-0">
            {output.sections!.map((section) => (
              <section key={section.heading}>
                <h3 className="px-4 pt-3 pb-1 font-semibold">{section.heading}</h3>
                <PointList points={section.points} />
              </section>
            ))}
          </CardContent>
        </Card>
      )}
    </div>
  );
}

function PointsCard({ title, points }: { title: string; points?: Point[] }) {
  if (!points || points.length === 0) return null;

  return (
    <Card className="gap-0 py-0">
      <CardHeader className="border-b px-4 py-3 [.border-b]:pb-3">
        <CardTitle className="text-base font-semibold">{title}</CardTitle>
        <CardAction>
          <CopyButton text={pointsText(title, points).join("\n").trim()} />
        </CardAction>
      </CardHeader>
      <CardContent className="px-0">
        <PointList points={points} />
      </CardContent>
    </Card>
  );
}

function PointList({ points }: { points: Point[] }) {
  return (
    <ul className="selectable divide-y">
      {points.map((point) => (
        <li key={`${point.start_ms}-${point.text}`} className="flex items-baseline gap-1.5 px-4 py-2.5">
          <TimestampChip ms={point.start_ms} />
          <p>{point.text}</p>
        </li>
      ))}
    </ul>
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
