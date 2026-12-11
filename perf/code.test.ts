import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0063 Code: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0063" } });
  await measure(app, "0063 Code mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0063 CODE");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
