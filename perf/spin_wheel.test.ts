import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0672 SpinWheel: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0672" } });
  await measure(app, "0672 SpinWheel mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0672 SPINWHEEL");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
