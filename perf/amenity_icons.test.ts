import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1796 AmenityIcons: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1796" } });
  await measure(app, "1796 AmenityIcons mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1796 AMENITYICONS");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
