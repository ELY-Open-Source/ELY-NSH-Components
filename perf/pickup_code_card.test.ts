import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0662 PickupCodeCard: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0662" } });
  await measure(app, "0662 PickupCodeCard mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0662 PICKUPCODECARD");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
