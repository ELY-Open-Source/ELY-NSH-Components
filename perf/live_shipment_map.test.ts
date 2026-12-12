import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0707 LiveShipmentMap: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0707" } });
  await measure(app, "0707 LiveShipmentMap theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
