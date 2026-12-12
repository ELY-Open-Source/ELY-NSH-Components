import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1428 ProxyStatus: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1428" } });
  await measure(app, "1428 ProxyStatus theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
