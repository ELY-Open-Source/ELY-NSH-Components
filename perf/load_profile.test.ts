import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2289 LoadProfile: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2289" } });
  await measure(app, "2289 LoadProfile mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2289 LOADPROFILE");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
