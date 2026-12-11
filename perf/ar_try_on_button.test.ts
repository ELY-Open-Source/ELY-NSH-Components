import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0606 ArTryOnButton: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0606" } });
  await measure(app, "0606 ArTryOnButton mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0606 ARTRYONBUTTON");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
