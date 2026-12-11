import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1676 DefrostButtons: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1676" } });
  await measure(app, "1676 DefrostButtons mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1676 DEFROSTBUTTONS");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
