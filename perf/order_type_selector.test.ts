import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0382 OrderTypeSelector: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0382" } });
  await measure(app, "0382 OrderTypeSelector mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0382 ORDERTYPESELECTOR");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
