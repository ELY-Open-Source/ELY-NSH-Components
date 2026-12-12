import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1236 ResourceDetail: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1236" } });
  await measure(app, "1236 ResourceDetail theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
