import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0958 ClassChat: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0958" } });
  await measure(app, "0958 ClassChat mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0958 CLASSCHAT");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
