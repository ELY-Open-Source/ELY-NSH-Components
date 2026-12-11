import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2111 ItemTooltip: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2111" } });
  await measure(app, "2111 ItemTooltip mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2111 ITEMTOOLTIP");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
