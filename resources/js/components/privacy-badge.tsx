import { cn } from "@/lib/utils";

/** Always visible wherever a run can happen: a cloud model gets the transcript. */
export function PrivacyBadge({ model }: { model: string }) {
  const isCloud = model.startsWith("claude");

  return (
    <span
      className={cn(
        "inline-flex h-5 items-center gap-1.5 rounded-[10px] px-2 text-xs font-medium",
        isCloud ? "bg-cloud/10 text-cloud" : "bg-local/10 text-local",
      )}
    >
      <span aria-hidden className="size-1.5 rounded-full bg-current" />
      {isCloud ? `Cloud · ${model}` : "Local"}
    </span>
  );
}
