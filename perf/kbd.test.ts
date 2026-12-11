import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0065 Kbd: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0065" } });
  await measure(app, "0065 Kbd mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0065 KBD");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
