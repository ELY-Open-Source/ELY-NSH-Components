import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1912 JoinRequest: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1912" } });
  await measure(app, "1912 JoinRequest mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1912 JOINREQUEST");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
