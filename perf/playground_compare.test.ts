import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2587 PlaygroundCompare: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2587" } });
  await measure(app, "2587 PlaygroundCompare mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2587 PLAYGROUNDCOMPARE");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
