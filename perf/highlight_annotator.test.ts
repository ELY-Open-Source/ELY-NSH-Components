import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0940 HighlightAnnotator: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0940" } });
  await measure(app, "0940 HighlightAnnotator mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0940 HIGHLIGHTANNOTATOR");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
