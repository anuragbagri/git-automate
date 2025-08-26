## it basically automates three command for a project 
1. git add .
2. git commit -m "message"
3. git push

## ways to do that 
1. clone the repo
2. run these commands
   ```bash
   cargo build --release
   ```
3. move the build to the project or ours
   ```bash
   cargo install --path ./
   ```
   specify the path of your project wtih respect to clone git-automate folder.

 4. run the command the terminal of teh project
    ```bash
    git-automate
    ```
