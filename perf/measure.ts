import type { App } from "nsh/test";

const WARM = 3000;
const SETTLE = 1000;
const RUN = 5000;
const COLLECT = 3000;

async function repeat(steps: () => Promise<void>, ms: number): Promise<void> {
  const start = Date.now();
  do {
    await steps();
  } while (Date.now() - start < ms);
}

/** Repeats `steps` for WARM ms, which moves the launch's frames out of the `--fps` 120-frame window, then for at least RUN ms as the scenario `name` ("NNNN Name …"): tools/perf.py measures the frames between its marks. */
export async function measure(app: App, name: string, steps: () => Promise<void>): Promise<void> {
  await repeat(steps, WARM);
  console.log(`@@perf ${name}`);
  await app.wait(SETTLE);
  await repeat(steps, RUN);
  console.log("@@perf -");
  await app.wait(COLLECT);
}
