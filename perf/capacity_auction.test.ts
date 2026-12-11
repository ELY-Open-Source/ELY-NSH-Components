import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2374 CapacityAuction: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2374" } });
  await measure(app, "2374 CapacityAuction mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2374 CAPACITYAUCTION");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
