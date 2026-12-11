import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1425 MediaBin: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1425" } });
  await measure(app, "1425 MediaBin mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1425 MEDIABIN");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
