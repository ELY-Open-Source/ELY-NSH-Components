import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0298 KeyboardToolbar: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0298" } });
  await measure(app, "0298 KeyboardToolbar mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0298 KEYBOARDTOOLBAR");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
