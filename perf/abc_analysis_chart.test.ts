import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0750 AbcAnalysisChart: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0750" } });
  await measure(app, "0750 AbcAnalysisChart mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0750 ABCANALYSISCHART");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
