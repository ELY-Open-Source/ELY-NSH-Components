import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1307 MixSnapshot: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1307" } });
  await measure(app, "1307 MixSnapshot mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1307 MIXSNAPSHOT");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
