import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1544 TwoWayTalk: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1544" } });
  await measure(app, "1544 TwoWayTalk theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
