import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1843 ChatList: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1843" } });
  await measure(app, "1843 ChatList theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
