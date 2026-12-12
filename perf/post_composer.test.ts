import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1863 PostComposer: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1863" } });
  await measure(app, "1863 PostComposer theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
