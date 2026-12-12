import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1887 HighlightsRow: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1887" } });
  await measure(app, "1887 HighlightsRow theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
