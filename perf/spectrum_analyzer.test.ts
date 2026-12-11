import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0345 SpectrumAnalyzer: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0345" } });
  await measure(app, "0345 SpectrumAnalyzer mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0345 SPECTRUMANALYZER");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
