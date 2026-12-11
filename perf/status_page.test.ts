import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1150 StatusPage: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1150" } });
  await measure(app, "1150 StatusPage mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1150 STATUSPAGE");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
