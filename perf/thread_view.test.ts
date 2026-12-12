import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1905 ThreadView: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1905" } });
  await measure(app, "1905 ThreadView theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
