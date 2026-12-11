import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2591 GraderConfig: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2591" } });
  await measure(app, "2591 GraderConfig mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2591 GRADERCONFIG");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
