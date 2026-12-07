import { CopyButton } from "@/components/copy-button";
import { Sheet, SheetHead } from "@/components/sheet";

export type EmailOutput = { subject: string; body: string };

export function FollowUpEmail({ output }: { output: EmailOutput }) {
  return (
    <Sheet>
      <SheetHead title="Follow-up email">
        <CopyButton quiet text={output.subject} label="Copy subject" />
        <CopyButton text={output.body} label="Copy body" />
      </SheetHead>
      <div className="selectable mt-1">
        <p className="mb-3 border-b pb-3">
          <span className="text-muted-foreground">Subject </span>
          <span className="font-medium">{output.subject}</span>
        </p>
        <p className="max-w-[65ch] leading-[1.6] whitespace-pre-wrap">{output.body}</p>
      </div>
    </Sheet>
  );
}
