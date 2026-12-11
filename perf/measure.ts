import type { App } from "nsh/test";

const SETTLE = 1000;
const RUN = 5000;
const COLLECT = 3000;

/** Repeats `steps` for at least RUN ms as the scenario `name` ("NNNN Name …"): tools/perf.py measures the frames between its marks. */
export async function measure(app: App, name: string, steps: () => Promise<void>): Promise<void> {
  console.log(`@@perf ${name}`);
  await app.wait(SETTLE);
  const start = Date.now();
  do {
    await steps();
  } while (Date.now() - start < RUN);
  console.log("@@perf -");
  await app.wait(COLLECT);
}
