import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0396 PaperTradingToggle: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0396" } });
  await measure(app, "0396 PaperTradingToggle mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0396 PAPERTRADINGTOGGLE");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
