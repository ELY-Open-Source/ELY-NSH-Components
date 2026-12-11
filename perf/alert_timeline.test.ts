import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1207 AlertTimeline: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1207" } });
  await measure(app, "1207 AlertTimeline mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1207 ALERTTIMELINE");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
