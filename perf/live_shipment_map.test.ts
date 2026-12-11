import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0707 LiveShipmentMap: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0707" } });
  await measure(app, "0707 LiveShipmentMap mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0707 LIVESHIPMENTMAP");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
