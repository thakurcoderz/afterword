import { cli, cliOf } from "@/lib/engines";
import { cn } from "@/lib/utils";

/** Always visible wherever a run can happen: Local only when the model runs on this Mac (Ollama). */
export function PrivacyBadge({ model }: { model: string }) {
  const { vendor } = cli(cliOf(model));

  return (
    <span
      className={cn(
        "inline-flex h-5 items-center gap-1.5 rounded-[10px] px-2 text-xs font-medium",
        vendor ? "bg-cloud/10 text-cloud" : "bg-local/10 text-local",
      )}
      title={vendor ? `Runs send the transcript to ${vendor}` : "Runs stay on this Mac"}
    >
      {!vendor && <span className="size-1.5 rounded-full bg-local" aria-hidden />}
      {vendor ? `Cloud · ${model}` : `Local · ${model.slice("ollama:".length)}`}
    </span>
  );
}
