# config/connectors

One class per external connector this repo depends on (AWS, secret manager, LLM providers), each exposing a base model/abstract class that concrete provider implementations subclass — same split as `aws/aws_bedrock`, `aws/aws_s3` in the previous repo generation. Grouped by provider once there's more than one connector for it (`aws/`, `llm/`, ...).

Empty until the first connector is actually implemented. Do not add a speculative class here ahead of a real caller.
