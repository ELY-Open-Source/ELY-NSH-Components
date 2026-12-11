import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0064 CodeBlock: scans its lines in and copies", async () => {
  const app = await open("../App.tsx", { storage: { page: "0064" } });
  await measure(app, "0064 CodeBlock scan and copy", async () => {
    for (let i = 0; i < 4; i++) {
      await app.press("0064 CODEBLOCK");
      await app.wait(600);
      await app.press("label:COPY CONFIG >> nth=0");
      await app.wait(200);
    }
  });
}, 60_000);
