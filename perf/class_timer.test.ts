import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0961 ClassTimer: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0961" } });
  await measure(app, "0961 ClassTimer mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0961 CLASSTIMER");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
