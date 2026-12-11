import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1237 InstanceCard: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1237" } });
  await measure(app, "1237 InstanceCard mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1237 INSTANCECARD");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
