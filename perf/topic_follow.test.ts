import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1974 TopicFollow: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1974" } });
  await measure(app, "1974 TopicFollow theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
