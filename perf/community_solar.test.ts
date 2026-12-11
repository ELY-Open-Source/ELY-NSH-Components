import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2390 CommunitySolar: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2390" } });
  await measure(app, "2390 CommunitySolar mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2390 COMMUNITYSOLAR");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
