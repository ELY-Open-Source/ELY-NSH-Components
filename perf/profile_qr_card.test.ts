import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1893 ProfileQrCard: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1893" } });
  await measure(app, "1893 ProfileQrCard mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1893 PROFILEQRCARD");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
