FROM rust:1.90 AS builder

WORKDIR /opt/utexo

COPY . .

RUN apt-get update && apt-get install -y build-essential \
        cmake \
        curl \
        file \
        git \
        musl-dev \
        musl-tools \
        libpq-dev \
        libssl-dev \
        linux-libc-dev \
        pkgconf

RUN cargo build --release -p rgb-uwallet \
    && mkdir bins \
    && cp ./target/release/rgb-uwallet ./bins/

FROM debian
RUN apt-get update && apt-get install -y libpq5 libssl-dev libpq-dev bash && rm -rf /var/lib/apt/lists/*

WORKDIR /opt/utexo

ENV RUST_LOG=info,sqlx=error

COPY --from=builder /opt/utexo/bins/ /opt/utexo/

EXPOSE 34007

# Set the entry point to the application
ENTRYPOINT ["./rgb-uwallet"]

# Provide default arguments for the entry point
