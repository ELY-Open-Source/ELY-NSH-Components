import { open } from "nsh/test";

type Options = Parameters<typeof open>[1];

const PLATFORMS = { desktop: ["macos"], phone: ["ios", "android"] } as const;

/** Opens `entry` as a desktop or a phone; null when this target runs neither. */
export async function openOn(kind: keyof typeof PLATFORMS, entry: string, options: Options = {}) {
  for (const platform of PLATFORMS[kind]) {
    try {
      return await open(entry, { ...options, platform });
    } catch (error) {
      if ((error as { code?: string }).code !== "ERR_NSH_TEST_UNSUPPORTED") throw error;
    }
  }
  return null;
}
