import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0711 CustomsStatusCard: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0711" } });
  await measure(app, "0711 CustomsStatusCard mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0711 CUSTOMSSTATUSCARD");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
