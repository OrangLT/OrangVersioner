FROM ghcr.io/actions/actions-runner:2.339.1
USER root
# rust needs c compiler
RUN apt-get update \
    && apt-get install -y --no-install-recommends build-essential \
    && rm -rf /var/lib/apt/lists/*
COPY start.sh /start.sh
# not root from here
USER runner
RUN curl --proto '=https' --tlsv1.2 -fsSL https://sh.rustup.rs | sh -s -- -y --profile minimal --component clippy
ENV PATH="/home/runner/.cargo/bin:${PATH}"
ENTRYPOINT ["/bin/bash", "/start.sh"]