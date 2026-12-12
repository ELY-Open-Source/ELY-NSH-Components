import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1637 RouteOptions: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1637" } });
  await measure(app, "1637 RouteOptions theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
