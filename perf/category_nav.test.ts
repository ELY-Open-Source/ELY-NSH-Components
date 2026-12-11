import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0614 CategoryNav: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0614" } });
  await measure(app, "0614 CategoryNav mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0614 CATEGORYNAV");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
