import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1979 SubscribeButton: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1979" } });
  await measure(app, "1979 SubscribeButton mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1979 SUBSCRIBEBUTTON");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
