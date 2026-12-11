import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0787 LockerPickupCode: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0787" } });
  await measure(app, "0787 LockerPickupCode mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0787 LOCKERPICKUPCODE");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
