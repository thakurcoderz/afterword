import { cli, cliOf } from "@/lib/engines";

/** Always visible wherever a run can happen. Every supported CLI sends the transcript to its vendor's cloud. */
export function PrivacyBadge({ model }: { model: string }) {
  const { vendor } = cli(cliOf(model));

  return (
    <span
      className="inline-flex h-5 items-center rounded-[10px] bg-cloud/10 px-2 text-xs font-medium text-cloud"
      title={`Runs send the transcript to ${vendor}`}
    >
      Cloud · {model}
    </span>
  );
}
