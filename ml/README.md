# ml

The ML pipeline: cleaning/preprocessing, robustness handling, training, post-processing, validation, retraining, model deployment. Python (`gutla-ml` in the uv workspace).

Every algorithm family (supervised, unsupervised, reinforcement, neural nets, CNN, VAE, LLM-based, classical feature extraction, plain IT algorithms, and experimental approaches) is selected through the `Registry` pattern (`Registry.instance().algorithm(config["algo"])`), driven by flags in `ml/config/config.yaml` — never an if/elif chain at the call site. No pipeline implemented yet.
