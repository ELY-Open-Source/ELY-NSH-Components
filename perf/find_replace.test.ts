import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0264 FindReplace: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0264" } });
  await measure(app, "0264 FindReplace mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0264 FINDREPLACE");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
