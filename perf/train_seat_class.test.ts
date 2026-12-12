import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1799 TrainSeatClass: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1799" } });
  await measure(app, "1799 TrainSeatClass theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
