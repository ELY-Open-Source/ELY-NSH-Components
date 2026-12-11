import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0409 BenchmarkCompare: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0409" } });
  await measure(app, "0409 BenchmarkCompare mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0409 BENCHMARKCOMPARE");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
