import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0995 GradingQueue: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0995" } });
  await measure(app, "0995 GradingQueue mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0995 GRADINGQUEUE");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
