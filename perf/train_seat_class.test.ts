import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1799 TrainSeatClass: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1799" } });
  await measure(app, "1799 TrainSeatClass mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1799 TRAINSEATCLASS");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
