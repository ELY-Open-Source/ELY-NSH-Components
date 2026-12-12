import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1310 ChannelEq: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1310" } });
  await measure(app, "1310 ChannelEq theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
