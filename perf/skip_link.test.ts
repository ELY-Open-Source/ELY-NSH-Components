import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0120 SkipLink: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0120" } });
  await measure(app, "0120 SkipLink mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0120 SKIPLINK");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
