import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1221 GraphqlPlayground: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1221" } });
  await measure(app, "1221 GraphqlPlayground mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1221 GRAPHQLPLAYGROUND");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
