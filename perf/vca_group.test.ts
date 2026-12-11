import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1306 VcaGroup: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1306" } });
  await measure(app, "1306 VcaGroup mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1306 VCAGROUP");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
