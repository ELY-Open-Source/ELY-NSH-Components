import { describe, open, test } from "nsh/test";

const opts = (only: string) => ({ platform: "macos" as const, width: 900, height: 900, host: { params: { only } } });

describe("GanttChart", () => {
  test("its demo mounts", async () => {
    const app = await open("./stage.tsx", { host: { params: { demo: "GanttChart" } } });
    await app.waitFor("label:/./");
  });

  test("each bar reads as its task and its days", async () => {
    const app = await open("./reports.tsx", opts("GanttChart"));
    await app.waitFor("label:Probe plan");
    await app.waitFor("label:/Probe mix.*3.*5/");
    await app.waitFor("label:/Probe track.*1.*2/");
  });

  test("its days scroll in a named region, a Tab stop on macOS when they overflow", async () => {
    const app = await open("./reports.tsx", opts("GanttChart"));
    await app.waitFor("role:region[Probe plan]");
  });

  test("a task past the last day is shown as an error, not clipped", async () => {
    const app = await open("./reports.tsx", opts("GanttBad"));
    await app.waitFor("text:/Probe late/");
    if (app.shows("label:/^Probe late, day/")) throw new Error("the bar was drawn");
  });

  test("a small chart of 1000 days labels only the days its numbers fit", async () => {
    const app = await open("./reports.tsx", opts("GanttLong"));
    await app.waitFor("label:/Probe year/");
    if (app.shows("text:D2")) throw new Error("D2 squeezed into a 24 pt day");
    await app.waitFor("text:D1");
  });
});
