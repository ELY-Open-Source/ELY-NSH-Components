import type { App } from "nsh/test";

const FLUSH = 3000;
const SETTLE = 1000;
const RUN = 5000;
const COLLECT = 3000;

/** Scrolls the theme row for FLUSH ms, cheap frames that move the launch's out of the `--fps` 120-frame window, then repeats `steps` for at least RUN ms as the scenario `name` ("NNNN Name …"): tools/perf.py measures the frames between its marks. */
export async function measure(app: App, name: string, steps: () => Promise<void>): Promise<void> {
  const flushed = Date.now();
  do {
    await app.scroll("id:themes", 300);
    await app.scroll("id:themes", -300);
  } while (Date.now() - flushed < FLUSH);
  console.log(`@@perf ${name}`);
  await app.wait(SETTLE);
  const start = Date.now();
  do {
    await steps();
  } while (Date.now() - start < RUN);
  console.log("@@perf -");
  await app.wait(COLLECT);
}
