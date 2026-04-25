## Contribute

Setup an alias to allow the devcontainer to be launched via podman (or use devcontainer if just using Docker):

```
alias devpod='DOCKER_CMD=podman devcontainer
```

If setting up the first time, run:

```
devpod up --workspace-folder .
```

Launching after the container is created is:

```
devpod exec --workspace-folder . zsh
```

After development is finished, you 
