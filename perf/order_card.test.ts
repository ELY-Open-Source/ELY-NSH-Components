import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0647 OrderCard: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0647" } });
  await measure(app, "0647 OrderCard mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0647 ORDERCARD");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
