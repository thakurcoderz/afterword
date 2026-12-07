import type { ReactNode } from "react";

import { TimestampChip } from "@/components/timestamp-chip";
import { cn } from "@/lib/utils";

/** One output as a single sheet: space separates its sections, nothing rules its rows. */
export function Sheet({ children }: { children: ReactNode }) {
  return <article className="rounded-lg border bg-card px-4 pt-1 pb-4">{children}</article>;
}

export function SheetHead({ title, level = 2, children }: { title: string; level?: 2 | 3; children?: ReactNode }) {
  const Heading = level === 2 ? "h2" : "h3";
  return (
    <div className={cn("flex flex-wrap items-center gap-x-2 gap-y-1", level === 2 ? "mt-3 min-h-9" : "mt-2 min-h-7")}>
      <Heading className={cn("mr-auto", level === 2 ? "text-base" : "font-medium")}>{title}</Heading>
      {children}
    </div>
  );
}

/** `ms` puts the timestamp before the text; `owner` adds theme.md's 2px ownership bar. */
export function SheetRow({ ms, owner, children }: { ms?: number; owner?: "mine" | "theirs"; children: ReactNode }) {
  return (
    <li
      className={cn(
        "flex items-baseline gap-2 py-1",
        owner && "border-l-2 pl-2.5",
        owner === "mine" && "border-primary",
        owner === "theirs" && "border-theirs",
      )}
    >
      {ms !== undefined && <TimestampChip ms={ms} />}
      <div className="selectable min-w-0 flex-1">{children}</div>
    </li>
  );
}

export function SheetList({ children }: { children: ReactNode }) {
  return <ul className="flex flex-col gap-0.5">{children}</ul>;
}
