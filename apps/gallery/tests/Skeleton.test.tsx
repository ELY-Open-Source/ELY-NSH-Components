import { describe, open, test } from "nsh/test";

const opts = (only: string) => ({ platform: "macos" as const, width: 900, height: 1400, storage: { only } });

describe("Skeleton", () => {
  test("its demo mounts", async () => {
    const app = await open("./stage.tsx", { storage: { demo: "Skeleton" } });
    await app.waitFor("role:progressbar[Loading]");
  });

  test("a busy progress that says loading", async () => {
    const app = await open("./feedback.tsx", opts("Skeleton"));
    await app.waitFor("role:progressbar[Loading]");
  });
});
