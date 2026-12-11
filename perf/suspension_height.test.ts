import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1684 SuspensionHeight: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1684" } });
  await measure(app, "1684 SuspensionHeight mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1684 SUSPENSIONHEIGHT");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
