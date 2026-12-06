import { CopyButton } from "@/components/copy-button";
import { Card, CardAction, CardContent, CardHeader, CardTitle } from "@/components/ui/card";

export type EmailOutput = { subject: string; body: string };

export function FollowUpEmail({ output }: { output: EmailOutput }) {
  return (
    <Card className="gap-0 py-0">
      <CardHeader className="border-b px-4 py-3 [.border-b]:pb-3">
        <CardTitle className="text-base font-semibold">Follow-up email</CardTitle>
        <CardAction className="flex gap-2">
          <CopyButton text={output.subject} label="Copy subject" />
          <CopyButton text={output.body} label="Copy body" />
        </CardAction>
      </CardHeader>
      <CardContent className="selectable px-4 py-3">
        <p className="mb-3 border-b pb-3">
          <span className="text-muted-foreground">Subject </span>
          <span className="font-medium">{output.subject}</span>
        </p>
        <p className="leading-[1.6] whitespace-pre-wrap">{output.body}</p>
      </CardContent>
    </Card>
  );
}
