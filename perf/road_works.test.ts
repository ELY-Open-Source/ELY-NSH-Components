import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2483 RoadWorks: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2483" } });
  await measure(app, "2483 RoadWorks mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2483 ROADWORKS");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
