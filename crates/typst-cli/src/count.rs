use ecow::eco_format;
use typst::World;
use typst::diag::{HintedStrResult, Warned};
use typst::introspection::Introspector;
use typst::layout::PagedDocument;
use typst::syntax::FileId;
use typst_html::HtmlDocument;

use crate::args::{CountCommand, Target};
use crate::compile::print_diagnostics;
use crate::set_failed;
use crate::world::SystemWorld;

/// Execute a count command.
pub fn count(command: &'static CountCommand) -> HintedStrResult<()> {
    let mut world =
        SystemWorld::new(Some(&command.input), &command.world, &command.process)?;

    // Reset everything and ensure that the main file is present.
    world.reset();
    world.source(world.main()).map_err(|err| err.to_string())?;

    // Compile the main file.
    let Warned { output, warnings } = match command.target {
        Target::Paged => typst::compile::<PagedDocument>(&world)
            .map(|output| output.map(|document| document.introspector)),
        Target::Html => typst::compile::<HtmlDocument>(&world)
            .map(|output| output.map(|document| document.introspector)),
    };

    match output {
        // Count and print results.
        Ok(introspector) => {
            let main_file_id = world.main();
            let (words, chars) =
                count_text(&introspector, command.exclude_imports, main_file_id);

            // Determine what to display based on flags
            let show_both = !command.words && !command.characters;

            if show_both || command.characters {
                println!("Characters: {chars}");
            }
            if show_both || command.words {
                println!("Words: {words}");
            }

            print_diagnostics(&world, &[], &warnings, command.process.diagnostic_format)
                .map_err(|err| eco_format!("failed to print diagnostics ({err})"))?;
        }

        // Print diagnostics.
        Err(errors) => {
            set_failed();
            print_diagnostics(
                &world,
                &errors,
                &warnings,
                command.process.diagnostic_format,
            )
            .map_err(|err| eco_format!("failed to print diagnostics ({err})"))?;
        }
    }

    Ok(())
}

/// Count words and characters in the document.
fn count_text(
    introspector: &Introspector,
    exclude_imports: bool,
    main_file_id: FileId,
) -> (usize, usize) {
    let mut total_words = 0;
    let mut total_chars = 0;

    // Iterate through all elements in the document
    for element in introspector.all() {
        // If exclude_imports is enabled, skip elements not from the main file
        if exclude_imports
            && let Some(file_id) = element.span().id()
            && file_id != main_file_id
        {
            continue;
        }

        // Extract plain text from each element
        let text = element.plain_text();

        if !text.is_empty() {
            // Count characters (Unicode codepoints)
            total_chars += text.chars().count();

            // Count words (split by whitespace)
            total_words += text.split_whitespace().count();
        }
    }

    (total_words, total_chars)
}
