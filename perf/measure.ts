import type { App } from "nsh/test";

const SETTLE = 1000;
const COLLECT = 3000;

/** Runs `steps` as the scenario `name` ("NNNN Name …"): tools/perf.py measures the frames between its marks. */
export async function measure(app: App, name: string, steps: () => Promise<void>): Promise<void> {
  console.log(`@@perf ${name}`);
  await app.wait(SETTLE);
  await steps();
  console.log("@@perf -");
  await app.wait(COLLECT);
}
