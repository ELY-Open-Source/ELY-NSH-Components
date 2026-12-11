import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0759 StocktakeReport: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0759" } });
  await measure(app, "0759 StocktakeReport mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0759 STOCKTAKEREPORT");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
