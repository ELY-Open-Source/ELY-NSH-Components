import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1851 LocationMessage: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1851" } });
  await measure(app, "1851 LocationMessage mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1851 LOCATIONMESSAGE");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
