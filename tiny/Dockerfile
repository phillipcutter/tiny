# Use the official Rust image as the base image
FROM rust:latest

# Set the working directory inside the container
WORKDIR /usr/src/tiny

# Copy the current directory contents into the container
COPY . .

# Build the project and run tests
RUN cargo build

# Command to run the tests (optional if you want to run tests by default)
ENTRYPOINT ["cargo", "run", "--"]


