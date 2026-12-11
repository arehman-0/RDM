import type { UpdateInfo } from "../types";

/** One-line message for the "Check for updates" result. */
export function describeUpdate(info: UpdateInfo): string {
  return info.available
    ? `Version ${info.latest} is available (you have ${info.current}).`
    : `You're up to date (version ${info.current}).`;
}
