import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2532 CitationChips: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2532" } });
  await measure(app, "2532 CitationChips mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2532 CITATIONCHIPS");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
