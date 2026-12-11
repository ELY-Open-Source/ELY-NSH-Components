import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0620 VisualSearchEntry: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0620" } });
  await measure(app, "0620 VisualSearchEntry mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0620 VISUALSEARCHENTRY");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
