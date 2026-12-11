import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0156 StatCard: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0156" } });
  await measure(app, "0156 StatCard mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0156 STATCARD");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
