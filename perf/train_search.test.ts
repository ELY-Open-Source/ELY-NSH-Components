import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1798 TrainSearch: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1798" } });
  await measure(app, "1798 TrainSearch mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1798 TRAINSEARCH");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
