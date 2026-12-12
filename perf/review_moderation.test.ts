import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0697 ReviewModeration: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0697" } });
  await measure(app, "0697 ReviewModeration theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
