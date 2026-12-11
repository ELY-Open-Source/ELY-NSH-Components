import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0795 NeighborDelivery: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0795" } });
  await measure(app, "0795 NeighborDelivery mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0795 NEIGHBORDELIVERY");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
