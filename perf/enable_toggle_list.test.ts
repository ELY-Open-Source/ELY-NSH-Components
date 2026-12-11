import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1594 EnableToggleList: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1594" } });
  await measure(app, "1594 EnableToggleList mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1594 ENABLETOGGLELIST");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
