import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0077 ProgressBar: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0077" } });
  await measure(app, "0077 ProgressBar mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0077 PROGRESSBAR");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
