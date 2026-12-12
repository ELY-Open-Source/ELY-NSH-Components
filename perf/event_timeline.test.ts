import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1542 EventTimeline: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1542" } });
  await measure(app, "1542 EventTimeline theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
