import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1544 TwoWayTalk: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1544" } });
  await measure(app, "1544 TwoWayTalk mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1544 TWOWAYTALK");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
