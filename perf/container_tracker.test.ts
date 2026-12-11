import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0712 ContainerTracker: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0712" } });
  await measure(app, "0712 ContainerTracker mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0712 CONTAINERTRACKER");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
