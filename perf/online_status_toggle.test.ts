import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1954 OnlineStatusToggle: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1954" } });
  await measure(app, "1954 OnlineStatusToggle mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1954 ONLINESTATUSTOGGLE");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
