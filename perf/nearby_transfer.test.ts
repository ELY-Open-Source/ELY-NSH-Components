import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0507 NearbyTransfer: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0507" } });
  await measure(app, "0507 NearbyTransfer mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0507 NEARBYTRANSFER");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
