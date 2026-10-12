import { z } from "zod";

export const configurationSchema = z
  .strictObject({
    apiBasePath: z.literal("/api/v1").default("/api/v1"),
    protocolVersion: z.literal(1).default(1),
  })
  .readonly();

export type Configuration = z.infer<typeof configurationSchema>;

export const configuration = configurationSchema.parse({});
