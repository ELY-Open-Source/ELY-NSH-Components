import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1864 MediaPost: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1864" } });
  await measure(app, "1864 MediaPost mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1864 MEDIAPOST");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
