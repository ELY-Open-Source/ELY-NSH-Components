import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0708 EtaCard: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0708" } });
  await measure(app, "0708 EtaCard mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0708 ETACARD");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
